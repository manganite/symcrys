"""The 2 point groups of one dimension, ``1`` and ``m`` ≡ ``-1`` (ITA 2016 § 2.1.3.16, p. 172).

The crate's module ``line_point_groups``: <https://docs.rs/symcrys/latest/symcrys/line_point_groups/index.html>.

>>> from symcrys.line_point_groups import LinePointGroup
>>> LinePointGroup("-1")
<LinePointGroup.M: 'm'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _Key

__all__ = ["LinePointGroup", "LinePointGroupSymbol"]

LinePointGroupSymbol: TypeAlias = Literal["1"] | Literal["m"]


class LinePointGroup(_Key):
    """A one-dimensional point group: ``1`` or ``m`` ≡ ``-1`` (ITA 2016 § 2.1.3.16, p. 172), in
    that order. A member is named after the symbol of the group, and its value is that symbol;
    the class makes the member from any text that the crate reads as such a group, and ``str()``
    writes its symbol.

    The crate's ``LinePointGroup``: <https://docs.rs/symcrys/latest/symcrys/line_point_groups/enum.LinePointGroup.html>.

    >>> LinePointGroup("1") is LinePointGroup.One
    True
    >>> str(LinePointGroup.M)
    'm'
    """

    _value_: LinePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    M = "m"
