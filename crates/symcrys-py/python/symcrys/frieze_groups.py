"""The 7 frieze groups (ITC Vol. E, 2nd ed., 2010, Part 2, pp. 32–38): groups of two dimensions
whose translations are those of a line, in the one setting the tables print, (ab).

The crate's module ``frieze_groups``: <https://docs.rs/symcrys/latest/symcrys/frieze_groups/index.html>.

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

FriezeGroupSymbol: TypeAlias = (
    Literal["p1"] | Literal["p211"] | Literal["p1m1"] | Literal["p11m"] | Literal["p11g"]
    | Literal["p2mm"] | Literal["p2mg"]
)


@_own_methods
class FriezeGroup(_AffineGroupKey):
    """A frieze group: one of the 7, in the order and with the numbers of ITC Vol. E (2nd ed.,
    2010), Part 2. A member is named after the symbol of the group in the setting (ab), and its
    value is that symbol; the class makes the member from any text that the crate reads as a
    frieze group (``p2``, in common use for ``p211``, as well), and ``str()`` writes its symbol.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``FriezeGroup``: <https://docs.rs/symcrys/latest/symcrys/frieze_groups/enum.FriezeGroup.html>.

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
        """The crystal system of the plane (ITC Vol. E Table 1.2.1.3, p. 6), that of its point
        group: rectangular with a reflection or glide reflection, oblique otherwise.

        >>> FriezeGroup.P11g.crystal_system()
        <PlaneCrystalSystem.Rectangular: 'rectangular'>
        """
        return cast(
            "PlaneCrystalSystem",
            _native.key_crystal_system(type(self).__name__, self._position()),
        )
