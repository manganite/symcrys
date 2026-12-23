"""The 2 line groups, the space groups of the line: ``p1``, with translations only, and ``pm``, with
reflections as well.

Notes
-----
Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.
Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension>.

Examples
--------
A chain of equal atoms at equal distances has the group ``pm``. It has reflection points in each
atom and halfway between two:

>>> from symcrys.line_groups import LineGroup
>>> chain = LineGroup("pm").standard_setting()
>>> [str(element.location) for element in chain.symmetry_elements()]
['0', '1/2']
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _AffineGroupKey
from symcrys._methods import _own_methods

__all__ = ["LineGroup", "LineGroupSymbol"]

#: The symbols of the members of `LineGroup`, for the annotations of a caller.
LineGroupSymbol: TypeAlias = Literal["p1"] | Literal["pm"]


@_own_methods
class LineGroup(_AffineGroupKey):
    """One of the 2 line groups, the space groups of the line: ``p1``, with translations only, and
    ``pm``, with reflections as well.

    Operations, Wyckoff positions and the asymmetric unit are asked of its one setting
    (`standard_setting`).

    Parameters
    ----------
    value : str
        The symbol of the group, ``p1`` or ``pm``; ``p-1`` is read as ``pm``, since on a line the
        reflection is the inversion. A member of the class is given back as it is.

    Raises
    ------
    ParseError
        For a text that is no symbol of a line group.
    TypeError
        For a value of another type.

    See Also
    --------
    symcrys.line_point_groups.LinePointGroup : The point groups of the line.

    Notes
    -----
    A member is named after the symbol, its lattice letter in upper case (``Pm``). ``<`` orders
    ``p1`` before ``pm``.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.
    Conventions: <https://manganite.github.io/symcrys/conventions.html#groups-of-one-dimension>.

    Examples
    --------
    The group with reflections, from its symbol and as the group with the inversion:

    >>> from symcrys.line_groups import LineGroup
    >>> LineGroup("pm")
    <LineGroup.Pm: 'pm'>
    >>> LineGroup("p-1") is LineGroup("pm")
    True

    Its Wyckoff positions: the general position and the two reflection points 1/2 and 0:

    >>> for p in LineGroup("pm").standard_setting().wyckoff_positions():
    ...     print(f"{p.multiplicity()}{p.letter()}", p.coordinates()[0])
    2c x
    1b 1/2
    1a 0
    """

    _value_: LineGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    P1 = "p1"
    Pm = "pm"
