"""The 7 frieze groups, the symmetry groups of patterns of the plane that repeat along one direction
only.

Notes
-----
Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line>.

Examples
--------
The seven groups with the operations that each has beside the translations along a and the
identity. A row of the letter V has the group ``p1m1``, a row of the letter D the group ``p11m``, a
line of footprints the group ``p11g``:

>>> from symcrys.frieze_groups import FriezeGroup
>>> for group in FriezeGroup:
...     operations = group.standard_setting().operations()
...     print(group, [str(op) for op in operations[1:]])
p1 []
p211 ['-x,-y']
p1m1 ['-x,y']
p11m ['x,-y']
p11g ['x+1/2,-y']
p2mm ['-x,-y', '-x,y', 'x,-y']
p2mg ['-x,-y', '-x+1/2,y', 'x+1/2,-y']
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

    Parameters
    ----------
    value : str
        The symbol of the group, such as ``p2mg``, white space anywhere, letters in lower case;
        ``p2`` is read as ``p211``. Each of the seven symbols is also read with the subscript a at
        its lattice letter, which names the direction of the translations: ``pa2mg`` is ``p2mg``. A
        member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a frieze group, such as ``pm``, that of a plane group.
        A symbol that both families have, such as ``p2mg``, is read as that of the frieze group.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.plane_groups.PlaneGroup : The groups of patterns that repeat along two directions.

    Notes
    -----
    A member is named after the symbol, its lattice letter in upper case (``P2mg``). ``<`` orders
    the groups by their number.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#the-plane-and-the-line>.

    Examples
    --------
    A group from its symbol, and another from the symbol ``p2``, in common use for ``p211``:

    >>> from symcrys.frieze_groups import FriezeGroup
    >>> FriezeGroup("p11m")
    <FriezeGroup.P11m: 'p11m'>
    >>> FriezeGroup("p2")
    <FriezeGroup.P211: 'p211'>

    The symmetry elements of ``p2mg``: rotation points, mirror lines normal to a, and one glide line
    along a:

    >>> p2mg = FriezeGroup("p2mg").standard_setting()
    >>> for element in p2mg.symmetry_elements():
    ...     print(element.kind, element.location)
    rotation 0,0
    rotation 1/2,0
    mirror 1/4,y
    mirror 3/4,y
    glide x,0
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

        Returns
        -------
        PlaneCrystalSystem
            The crystal system, that of the point group.

        Examples
        --------
        The two oblique groups, with translations only and with rotations:

        >>> from symcrys.frieze_groups import FriezeGroup
        >>> from symcrys.plane_point_groups import PlaneCrystalSystem
        >>> oblique = PlaneCrystalSystem("oblique")
        >>> [str(g) for g in FriezeGroup if g.crystal_system() is oblique]
        ['p1', 'p211']

        A glide reflection makes a group rectangular:

        >>> str(FriezeGroup("p11g").crystal_system())
        'rectangular'
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )
