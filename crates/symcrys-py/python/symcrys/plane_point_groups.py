"""The 10 plane point groups, the point groups of two dimensions (ITA 2016 Table 3.2.3.1, pp.
742–744).

The crate's module ``plane_point_groups``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/index.html>.

>>> from symcrys.plane_point_groups import PlanePointGroup
>>> PlanePointGroup("4mm")
<PlanePointGroup.FourMm: '4mm'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _Key

__all__ = ["PlanePointGroup", "PlanePointGroupSymbol"]

PlanePointGroupSymbol: TypeAlias = (
    Literal["1"] | Literal["2"] | Literal["m"] | Literal["2mm"] | Literal["4"] | Literal["4mm"]
    | Literal["3"] | Literal["3m"] | Literal["6"] | Literal["6mm"]
)


class PlanePointGroup(_Key):
    """A plane point group: one of the 10 two-dimensional crystallographic point groups, in the
    order of ITA 2016 Table 3.2.1.1 (p. 720). A member is named after the symbol of the group,
    and its value is that symbol; the class makes the member from any text that the crate reads
    as a plane point group, and ``str()`` writes its symbol.

    The crate's ``PlanePointGroup``: <https://docs.rs/symcrys/latest/symcrys/plane_point_groups/enum.PlanePointGroup.html>.

    >>> PlanePointGroup("2mm") is PlanePointGroup.TwoMm
    True
    >>> str(PlanePointGroup.M)
    'm'
    """

    _value_: PlanePointGroupSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    Two = "2"
    M = "m"
    TwoMm = "2mm"
    Four = "4"
    FourMm = "4mm"
    Three = "3"
    ThreeM = "3m"
    Six = "6"
    SixMm = "6mm"
