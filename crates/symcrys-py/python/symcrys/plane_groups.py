"""The 17 plane groups (ITA 2016 Chapter 2.2, pp. 176–192).

The crate's module ``plane_groups``: <https://docs.rs/symcrys/latest/symcrys/plane_groups/index.html>.

>>> from symcrys.plane_groups import PlaneGroup
>>> PlaneGroup("pmg")
<PlaneGroup.P2mg: 'p2mg'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _Key

__all__ = ["PlaneGroup", "PlaneGroupSymbol"]

PlaneGroupSymbol: TypeAlias = (
    Literal["p1"] | Literal["p2"] | Literal["pm"] | Literal["pg"] | Literal["cm"] | Literal["p2mm"]
    | Literal["p2mg"] | Literal["p2gg"] | Literal["c2mm"] | Literal["p4"] | Literal["p4mm"]
    | Literal["p4gm"] | Literal["p3"] | Literal["p3m1"] | Literal["p31m"] | Literal["p6"]
    | Literal["p6mm"]
)


class PlaneGroup(_Key):
    """A plane group: one of the 17 two-dimensional space groups, in ITA's order (ITA 2016
    Chapter 2.2, pp. 176–192). A member is named after the short Hermann–Mauguin symbol of the
    group, its lattice letter upper case, and its value is that symbol; the class makes the member
    from any text that the crate reads as a plane group, and ``str()`` writes its symbol.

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
