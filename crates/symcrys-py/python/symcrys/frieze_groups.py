"""The 7 frieze groups, the symmetry groups of patterns of the plane that repeat along one direction
only.

Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.

>>> from symcrys.frieze_groups import FriezeGroup
>>> FriezeGroup("p2mg")
<FriezeGroup.P2mg: 'p2mg'>
"""

from __future__ import annotations

from typing import TYPE_CHECKING, Literal, TypeAlias, cast

from symcrys import _native
from symcrys._keys import _AffineGroupKey
from symcrys._methods import _own_methods

if TYPE_CHECKING:
    from symcrys.plane_point_groups import PlaneCrystalSystem

__all__ = ["FriezeGroup", "FriezeGroupSymbol"]

#: The symbols of the members of `FriezeGroup`, for the annotations of a caller.
FriezeGroupSymbol: TypeAlias = (
    Literal["p1"] | Literal["p211"] | Literal["p1m1"] | Literal["p11m"] | Literal["p11g"]
    | Literal["p2mm"] | Literal["p2mg"]
)


@_own_methods
class FriezeGroup(_AffineGroupKey):
    """One of the 7 frieze groups, the symmetry groups of patterns of the plane that repeat along
    one direction only.

    The pattern repeats along a, and along b not at all. After the lattice letter, the symbol gives
    the rotation, the symmetry normal to a, and that normal to b: ``p1m1`` has mirror lines normal
    to a, ``p11m`` one along a. Operations, Wyckoff positions and the asymmetric unit are asked of
    its one setting (`standard_setting`).

    Made from its symbol, ``FriezeGroup("p2mg")``, white space anywhere, letters in lower case;
    ``p2`` is read as ``p211``. Each of the seven symbols is also read with the subscript a at its
    lattice letter, which names the direction of the translations: ``pa2mg`` is ``p2mg``. A member
    is named after the symbol, its lattice letter in upper case (``P2mg``); ``<`` orders the groups
    by their number.

    Raises `ParseError` for a text that is no symbol of a frieze group and `TypeError` for a value
    that is no `str`.

    Printed source: ITC Vol. E, 2nd ed. (2010), Part 2 (pp. 32–38), the tables of the 7 groups.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> FriezeGroup("p11m") is FriezeGroup.P11m
    True
    >>> FriezeGroup("p2") is FriezeGroup.P211
    True
    >>> str(FriezeGroup.P1)
    'p1'
    """

    _value_: FriezeGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    P1 = "p1"
    P211 = "p211"
    P1m1 = "p1m1"
    P11m = "p11m"
    P11g = "p11g"
    P2mm = "p2mm"
    P2mg = "p2mg"

    def crystal_system(self) -> PlaneCrystalSystem:
        """The crystal system: rectangular with a reflection or glide reflection, oblique otherwise.

        >>> FriezeGroup.P11g.crystal_system()
        <PlaneCrystalSystem.Rectangular: 'rectangular'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )
