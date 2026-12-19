"""The 32 crystal classes, the point groups of three dimensions without time reversal (ITA 2016
Table 3.2.3.2, pp. 745–769).

The crate's module ``crystal_classes``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/index.html>.

>>> from symcrys.crystal_classes import CrystalClass
>>> CrystalClass("4/m 2/m 2/m")
<CrystalClass.FourOverMmm: '4/mmm'>
"""

from __future__ import annotations

from typing import Literal, TypeAlias

from symcrys._keys import _Key

__all__ = ["CrystalClass", "CrystalClassSymbol"]

CrystalClassSymbol: TypeAlias = (
    Literal["1"] | Literal["-1"] | Literal["2"] | Literal["m"] | Literal["2/m"] | Literal["222"]
    | Literal["mm2"] | Literal["mmm"] | Literal["4"] | Literal["-4"] | Literal["4/m"]
    | Literal["422"] | Literal["4mm"] | Literal["-42m"] | Literal["4/mmm"] | Literal["3"]
    | Literal["-3"] | Literal["32"] | Literal["3m"] | Literal["-3m"] | Literal["6"] | Literal["-6"]
    | Literal["6/m"] | Literal["622"] | Literal["6mm"] | Literal["-6m2"] | Literal["6/mmm"]
    | Literal["23"] | Literal["m-3"] | Literal["432"] | Literal["-43m"] | Literal["m-3m"]
)


class CrystalClass(_Key):
    """A crystal class: one of the 32 crystallographic point groups, in the order of ITA 2016
    Table 3.2.3.2 (pp. 745–769). A member is named after the short Hermann–Mauguin symbol of the
    class, and its value is that symbol; the class makes the member from any text that the crate
    reads as a crystal class (full symbols, other spellings of the overbar, Schoenflies symbols),
    and ``str()`` writes its symbol.

    The crate's ``CrystalClass``: <https://docs.rs/symcrys/latest/symcrys/crystal_classes/enum.CrystalClass.html>.

    >>> CrystalClass("4/mmm") is CrystalClass.FourOverMmm
    True
    >>> CrystalClass("m3m")
    <CrystalClass.MBar3M: 'm-3m'>
    >>> str(CrystalClass.Three2)
    '32'
    """

    _value_: CrystalClassSymbol

    # The members, written by scripts/members.py from crates/members.txt.
    One = "1"
    Bar1 = "-1"
    Two = "2"
    M = "m"
    TwoOverM = "2/m"
    Two22 = "222"
    Mm2 = "mm2"
    Mmm = "mmm"
    Four = "4"
    Bar4 = "-4"
    FourOverM = "4/m"
    Four22 = "422"
    FourMm = "4mm"
    Bar42M = "-42m"
    FourOverMmm = "4/mmm"
    Three = "3"
    Bar3 = "-3"
    Three2 = "32"
    ThreeM = "3m"
    Bar3M = "-3m"
    Six = "6"
    Bar6 = "-6"
    SixOverM = "6/m"
    Six22 = "622"
    SixMm = "6mm"
    Bar6M2 = "-6m2"
    SixOverMmm = "6/mmm"
    Two3 = "23"
    MBar3 = "m-3"
    Four32 = "432"
    Bar43M = "-43m"
    MBar3M = "m-3m"
