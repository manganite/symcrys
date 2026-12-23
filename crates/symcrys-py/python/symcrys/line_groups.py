"""The 2 line groups, the space groups of the line: ``p1``, with translations only, and ``pm``, with
reflections as well.

Guide: <https://manganite.github.io/symcrys/groups-with-translations.html>.

>>> from symcrys.line_groups import LineGroup
>>> LineGroup("p-1")
<LineGroup.Pm: 'pm'>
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

    Made from its symbol, ``LineGroup("pm")``; ``p-1`` is read as ``pm``. A member is named after
    the symbol, its lattice letter in upper case (``Pm``); ``<`` orders ``p1`` before ``pm``.

    Raises `ParseError` for a text that is no symbol of a line group and `TypeError` for a value
    that is no `str`.

    Printed source: D. B. Litvin, *Magnetic Space Groups* (2007), Table 3-1D.

    Guide: <https://manganite.github.io/symcrys/families.html#keys>.

    >>> LineGroup("p1") is LineGroup.P1
    True
    >>> str(LineGroup.Pm)
    'pm'
    """

    _value_: LineGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    P1 = "p1"
    Pm = "pm"
