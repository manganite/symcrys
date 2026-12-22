"""The 2 line groups, the space groups of one dimension, ``p1`` and ``pm`` ≡ ``p-1`` (ITA 2016
§ 2.1.3.16, p. 172), in the one setting each has.

The crate's module ``line_groups``: <https://docs.rs/symcrys/latest/symcrys/line_groups/index.html>.

>>> from symcrys.line_groups import LineGroup
>>> LineGroup("p-1")
<LineGroup.Pm: 'pm'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _AffineGroupKey
from symcrys._methods import _own_methods

__all__ = ["LineGroup", "LineGroupSymbol"]

LineGroupSymbol: TypeAlias = Literal["p1"] | Literal["pm"]


@_own_methods
class LineGroup(_AffineGroupKey):
    """A line group: one of the 2 one-dimensional space groups, ``p1`` and ``pm`` ≡ ``p-1``
    (ITA 2016 § 2.1.3.16, p. 172), in the order of the numbers of their families in D. B.
    Litvin, *Magnetic Space Groups* (2007), Table 3-1D. A member is named after the symbol of
    the group, its lattice letter upper case, and its value is that symbol; the class makes the
    member from any text that the crate reads as a line group, and ``str()`` writes its symbol.

    Raises `ParseError` for a text that the crate does not read as one, and `TypeError` for a
    value that is no `str`.

    The crate's ``LineGroup``: <https://docs.rs/symcrys/latest/symcrys/line_groups/enum.LineGroup.html>.

    >>> LineGroup("p1") is LineGroup.P1
    True
    >>> str(LineGroup.Pm)
    'pm'
    """

    _value_: LineGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    P1 = "p1"
    Pm = "pm"
